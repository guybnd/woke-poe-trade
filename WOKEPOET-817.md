---
id: WOKEPOET-817
title: 'PoE 2 Drop counter: PoE 2 item names, maps from the area table (brief 15)'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T17:48:50.885Z'
    comment: Created ticket.
    id: a-2026-11-30t17-48-50-885z
  - type: activity
    user: Agent
    date: '2026-11-30T17:48:50.885Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t17-48-50-885z
  - type: comment
    user: Agent
    comment: >-
      Merged as PR 1262. Drop counter in PoE 2: PoE 2 item names (ninja-priced
      first), maps from the area table, hotkey, icon off while levelling.
    date: '2026-11-30T21:44:45.625Z'
    completionComment: true
    id: c-2026-11-30t21-44-45-625z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T21:44:45.625Z'
  - type: comment
    user: Agent
    comment: >-
      Merged as PR 1262. Picks pending on
      https://claude.ai/artifact/7LSWPxJCCwypup1FSvWnRp (A built).
    completionComment: true
    date: '2026-11-30T21:44:49.435Z'
    id: c-2026-11-30t21-44-49-435z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T21:44:50.135Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.628Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1262'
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
PoE 2 parity brief 15. PR https://github.com/guybnd/woke-poe-trade/pull/1262 (stacked on #1234). Picks: https://claude.ai/artifact/7LSWPxJCCwypup1FSvWnRp (A built: counts only, kind hint).
