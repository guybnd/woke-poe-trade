---
id: WOKEPOET-827
title: 'PoE 2: Socketables lookup by kind and slot in Ctrl+Space'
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
    date: '2026-12-01T01:03:21.869Z'
    comment: Created ticket.
    id: a-2026-12-01t01-03-21-869z
  - type: comment
    user: Agent
    comment: 'PR 1298 merged: PoE 2 socketables lookup.'
    date: '2026-12-01T01:54:32.542Z'
    completionComment: true
    id: c-2026-12-01t01-54-32-542z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T01:54:32.542Z'
  - type: comment
    user: Agent
    comment: 'Merged PR 1298: PoE 2 Ctrl+Space socketables by kind and slot.'
    completionComment: true
    date: '2026-12-01T01:54:48.808Z'
    id: c-2026-12-01t01-54-48-808z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T01:54:55.140Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.416Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1298'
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
Runes, soul cores, idols: what each gives per slot, priced; Ctrl+Space. Feature map idea-socketables-lookup (Build). Branch poe2-socketables.
