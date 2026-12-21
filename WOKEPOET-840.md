---
id: WOKEPOET-840
title: PoE 2 maintenance audit + shared-code merges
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
    date: '2026-12-01T03:10:28.745Z'
    comment: Created ticket.
    id: a-2026-12-01t03-10-28-745z
  - type: comment
    user: Agent
    comment: PR 1311 merged (Guy picked these merges on the audit page).
    date: '2026-12-01T03:10:42.963Z'
    completionComment: true
    id: c-2026-12-01t03-10-42-963z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T03:10:42.964Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1311: shared run timer core, loot filter matching helpers, and
      tree canvas composable for PoE 1 and PoE 2.
    completionComment: true
    date: '2026-12-01T03:10:47.976Z'
    id: c-2026-12-01t03-10-47-976z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T03:10:49.681Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.322Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1311'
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
Audit page: https://claude.ai/artifact/D4rqRLKpeDSz4o7fDdvViW (keep one repo). Guy picked Merge for run timer, tree view, loot match; Leave for the rest. NeverSink merge dropped (PR 1297 retired PoE 1 download). Built in PR 1311.
