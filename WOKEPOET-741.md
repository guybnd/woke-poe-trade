---
id: WOKEPOET-741
title: 'Loot tab: retire items that no longer drop (Guy''s review)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-692
history:
  - type: activity
    user: Agent
    date: '2026-11-29T06:44:38.749Z'
    comment: Created ticket.
    id: a-2026-11-29t06-44-38-749z
  - type: activity
    user: Agent
    date: '2026-11-29T06:44:38.749Z'
    comment: Created as subtask of WOKEPOET-692.
    id: a-2026-11-29t06-44-38-749z
  - type: comment
    user: Agent
    comment: 'Merged PR 1139 (CI green): 164 retired items, cards kept.'
    date: '2026-11-29T06:48:23.616Z'
    completionComment: true
    id: c-2026-11-29t06-48-23-616z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T06:48:23.616Z'
  - type: comment
    user: Agent
    comment: >-
      164 items Guy ticked added to RETIRED (exact-name group in own-rules.ts);
      divination cards kept. Priced items still get their row back.
    completionComment: true
    date: '2026-11-29T06:48:27.356Z'
    id: c-2026-11-29t06-48-27-356z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T06:48:28.099Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.918Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1139'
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
Review page https://claude.ai/artifact/NvfVSDYmSx89zEwuktExxW (193 rows with no Covens/last-league price, poewiki removal_version). Guy ticked 164, kept all divination cards. Added to RETIRED in own-rules.ts. PR https://github.com/guybnd/woke-poe-trade/pull/1139
