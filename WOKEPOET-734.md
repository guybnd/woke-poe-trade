---
id: WOKEPOET-734
title: 'PoE2 5: campaign runner for PoE2 acts'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:04.655Z'
    comment: Created ticket.
    id: a-2026-11-29t01-11-04-655z
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:04.655Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-29t01-11-04-655z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T16:17:26.076Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t16-17-26-076z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T16:17:26.076Z'
  - type: comment
    user: Agent
    comment: >-
      PR 1250 (https://github.com/guybnd/woke-poe-trade/pull/1250) adds
      Exile-UI's PoE 2 act guide (MIT) as the Campaign route, plus Ctrl+Space
      zone cards. Pick page, all A built:
      https://claude.ai/artifact/1vfQMfpHxQ5uLusVwf5dHn
    date: '2026-11-30T16:17:27.745Z'
    selfAttested: true
    id: c-2026-11-30t16-17-27-745z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T16:49:28.315Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t16-49-28-315z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T16:49:35.464Z'
  - type: comment
    user: Agent
    comment: >-
      PR 1250 merged. The Campaign tool follows Exile-UI's PoE 2 act guide in
      PoE 2, and Ctrl+Space shows campaign zone cards.
    date: '2026-11-30T20:39:17.460Z'
    completionComment: true
    id: c-2026-11-30t20-39-17-460z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T20:39:17.460Z'
  - type: comment
    user: Agent
    comment: >-
      The Campaign tool follows a PoE 2 route in PoE 2: Exile-UI's act guide
      (MIT), Acts 1-4 and the Interludes. The route is a data file built by
      scripts/build-poe2-route.mjs. PoE 2 progress is kept in config.poe2, and
      Ctrl+Space shows a card for each zone. All A picks are built; Guy's picks
      are still pending on https://claude.ai/artifact/1vfQMfpHxQ5uLusVwf5dHn
    completionComment: true
    date: '2026-11-30T20:39:23.320Z'
    id: c-2026-11-30t20-39-23-320z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T20:39:24.884Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.678Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1250'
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

