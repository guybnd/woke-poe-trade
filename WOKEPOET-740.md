---
id: WOKEPOET-740
title: Unid Shaper Prismatic Jewel guessed as Anima Stone
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T06:08:51.714Z'
    comment: Created ticket.
    id: a-2026-11-29t06-08-51-714z
  - type: comment
    user: Agent
    comment: 'PR 1135 merged, CI green, adversarial review done.'
    date: '2026-11-29T06:24:34.139Z'
    completionComment: true
    id: c-2026-11-29t06-24-34-139z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T06:24:34.139Z'
  - type: comment
    user: Agent
    comment: >-
      Unid uniques narrowed by influence (poewiki table of influenced uniques);
      unsure art guess shows the plain picker with no best match; Change list
      kept after narrowing with ruled-out uniques last.
    completionComment: true
    date: '2026-11-29T06:24:37.495Z'
    id: c-2026-11-29t06-24-37-495z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T06:24:39.034Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.962Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1135'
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
Unid unique Prismatic Jewel (Shaper Item, linked in chat) showed picker with The Anima Stone as best match; it's Sublime Vision. Fix: narrow candidates by influence; unsure art guess shows plain picker, no best match. PR https://github.com/guybnd/woke-poe-trade/pull/1135
