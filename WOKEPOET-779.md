---
id: WOKEPOET-779
title: 'Always on: mouse Back, and open/change rows in place'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ux
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T05:47:47.368Z'
    comment: Created ticket.
    id: a-2026-11-30t05-47-47-368z
  - type: activity
    user: Agent
    date: '2026-11-30T05:56:41.015Z'
    comment: >-
      Mouse Back fix merged (PR 1194). Inline open/edit waits on Guy's picks:
      https://claude.ai/artifact/VRrkf7h3ZvHYbcbBnUaYtC
    id: a-2026-11-30t05-56-41-015z
  - type: comment
    user: Agent
    comment: >-
      Mouse Back (PR 1194) and inline unfold + chips + right-click (PR 1199)
      merged.
    date: '2026-11-30T07:02:20.519Z'
    completionComment: true
    id: c-2026-11-30t07-02-20-519z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T07:02:20.519Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1194 (mouse Back) and PR 1199 (1A unfold in place, 2C chips +
      right-click).
    completionComment: true
    date: '2026-11-30T07:02:25.741Z'
    id: c-2026-11-30t07-02-25-741z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T07:02:26.845Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.280Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1199'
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
Guy 2026-11-30: (1) open a category or change it inline on Always on; (2) mouse Back after jumping from Always on. Back fix: branch woke/always-on-back. Inline pick page: https://claude.ai/artifact/VRrkf7h3ZvHYbcbBnUaYtC (db collection `choice`). Build inline only after Guy says build; coordinate with the Unify Alt+F thread (CurrencyTab, section-modes).
