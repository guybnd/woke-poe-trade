---
id: WOKEPOET-759
title: 'Loot filter: one Strictness moves the Gear line too'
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
    date: '2026-11-29T12:45:34.821Z'
    comment: Created ticket.
    id: a-2026-11-29t12-45-34-821z
  - type: comment
    user: Agent
    comment: PR 1166 merged after a separate bug review and green CI.
    date: '2026-11-29T12:59:12.184Z'
    completionComment: true
    id: c-2026-11-29t12-59-12-184z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T12:59:12.184Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1166: the Strictness slider shows on the Gear tab too and moves
      the Gear line +10 a level; a dragged line is a bias; weights stay fixed;
      old lines are moved once at the filter's level.
    completionComment: true
    date: '2026-11-29T12:59:23.226Z'
    id: c-2026-11-29t12-59-23-226z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T12:59:24.438Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.561Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1166'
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
Guy's pick A + W1 (pick page https://claude.ai/artifact/AHNcBaApaLM2UdQsbNtPaT): the Strictness slider shows on the Gear tab too and moves the Gear line +10 a level; dragging the line sets a bias; weights stay fixed. PR https://github.com/guybnd/woke-poe-trade/pull/1166.
