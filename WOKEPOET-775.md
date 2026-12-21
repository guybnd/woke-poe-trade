---
id: WOKEPOET-775
title: 'Loot: Boss drops, also world drops section is always empty'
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
    date: '2026-11-30T03:52:31.256Z'
    comment: Created ticket.
    id: a-2026-11-30t03-52-31-256z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-30T03:56:16.125Z'
  - type: activity
    user: Agent
    date: '2026-11-30T03:56:16.884Z'
    comment: Updated implementation link.
    id: a-2026-11-30t03-56-16-884z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1187 (58c715e8): Boss drops, also world drops fills from the
      wiki boss flag; By price estimate default per Guy.
    date: '2026-11-30T04:43:45.208Z'
    completionComment: true
    id: c-2026-11-30t04-43-45-208z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T04:43:45.208Z'
  - type: comment
    user: Agent
    comment: >-
      Section fills: bases with a world unique and a boss-only unique (wiki boss
      flag b, mechanics excluded) move from Uniques/High variance; Chase and
      Early league keep theirs; By price estimate default. Follow-up: boss
      tick-in + unique base panel redesign (pick A).
    completionComment: true
    date: '2026-11-30T04:43:46.860Z'
    id: c-2026-11-30t04-43-46-860z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T04:43:47.459Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.367Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1187'
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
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
The section only took NeverSink's t3boss tier; the Loot tab's own unique lists never use that tier, so ~80 bases with a world unique and a boss-only unique (Onyx Amulet, Gold Ring...) sit in Uniques/High variance. Fix on branch boss-world-drops (wiki drop data gets a boss flag `b`). Waiting on Guy in the project thread: A every such base (recommended, built), B only where the boss unique beats the world average, C remove the section.
