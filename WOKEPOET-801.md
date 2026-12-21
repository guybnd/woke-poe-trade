---
id: WOKEPOET-801
title: 'PoE 2: import GGG''s passive tree export (tree + ascendancies)'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:44.994Z'
    comment: Created ticket.
    id: a-2026-11-30t14-49-44-994z
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:44.994Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t14-49-44-994z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T14:49:48.245Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t14-49-48-245z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T14:49:48.245Z'
  - type: activity
    user: Agent
    date: '2026-11-30T14:53:13.833Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1235 open; adversarial
      review and CI running.
    id: a-2026-11-30t14-53-13-833z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T15:21:31.043Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t15-21-31-043z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T15:21:34.134Z'
  - type: comment
    user: Agent
    comment: 'Merged as PR 1235: tree data + loader + Ctrl+Space passive answers.'
    date: '2026-11-30T20:03:58.395Z'
    completionComment: true
    id: c-2026-11-30t20-03-58-395z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T20:03:58.395Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 passive tree from GGG's export (patch 0.5.5): build-poe2-tree.mjs →
      data/poe2/passive-tree.json, PoE 2-only loader (class + Abyssal Lich
      overrides, nodeIn, neighbours), and Ctrl+Space passive answers via the
      registry (anoints priced, poe2db links). Two adversarial reviews, all
      fixes in.
    completionComment: true
    date: '2026-11-30T20:04:02.228Z'
    id: c-2026-11-30t20-04-02-228z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T20:04:03.067Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.678Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1235'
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
Groundwork for PoE 2 PoB builds (WOKEPOET-735). Repeatable script reading grindinggear/poe2-skilltree-export data.json → renderer/public/data/poe2/passive-tree.json, plus a PoE 2-only loader in renderer/src/assets/data/poe2/. No UI. PoE 1 untouched.
