---
id: WOKEPOET-677
title: 'PoE2 rewrite: loot filter'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-674
history:
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:28.651Z'
    comment: Created ticket.
    id: a-2026-11-28t00-51-28-651z
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:28.651Z'
    comment: Created as subtask of WOKEPOET-674.
    id: a-2026-11-28t00-51-28-651z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T17:52:31.203Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t17-52-31-203z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T17:52:31.203Z'
  - type: activity
    user: Agent
    date: '2026-11-30T17:52:32.544Z'
    comment: >-
      Building in wt\poe2-filter (branch poe2-filter): own PoE 2 editor in
      loot-filter/poe2 (NeverSink PoE 2 filter from GitHub, Loot tab with
      rulers, Alt+F card, Ctrl+Space). Option A built; pick page:
      https://claude.ai/artifact/XdMEfcFFH8xCYwWthXiUuD
    id: a-2026-11-30t17-52-32-544z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T18:24:33.254Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t18-24-33-254z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T18:24:38.451Z'
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1270 (PoE 2 Loot filter: NeverSink PoE 2 filter, Loot tab
      rulers, Alt+F, strictness, Ctrl+Space). Picks pending at
      https://claude.ai/artifact/XdMEfcFFH8xCYwWthXiUuD.
    date: '2026-11-30T21:16:50.818Z'
    completionComment: true
    id: c-2026-11-30t21-16-50-818z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T21:16:50.818Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Loot filter tool merged (PR 1270). Option A built; picks at
      https://claude.ai/artifact/XdMEfcFFH8xCYwWthXiUuD still pending.
    completionComment: true
    date: '2026-11-30T21:16:52.612Z'
    id: c-2026-11-30t21-16-52-612z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T21:16:53.615Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.677Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1270'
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

