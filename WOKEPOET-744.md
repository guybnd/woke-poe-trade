---
id: WOKEPOET-744
title: 'Loot filter: 6-linked uniques green, 5-linked cyan (not like plain uniques)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T09:07:37.610Z'
    comment: Created ticket.
    id: a-2026-11-29t09-07-37-610z
  - type: comment
    user: Agent
    comment: PR 1148 merged.
    date: '2026-11-29T09:14:56.992Z'
    completionComment: true
    id: c-2026-11-29t09-14-56-992z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T09:14:56.992Z'
  - type: comment
    user: Agent
    comment: >-
      Merged b4e2fd70: 6-linked uniques brown on maroon with green
      edge/beam/star, 5-linked cyan, rare l5/l6 edge marks swapped to match.
    completionComment: true
    date: '2026-11-29T09:15:02.623Z'
    id: c-2026-11-29t09-15-02-623z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T09:15:03.333Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.890Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1148'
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
Guy 2026-11-29: 6-link unique look reads like a normal unique on Classic. Picked NeverSink 6-link look A + 5-link A, colours swapped. PR https://github.com/guybnd/woke-poe-trade/pull/1148. Mock https://claude.ai/artifact/CDBP8KbPRtaJWeUEPTBg8B
