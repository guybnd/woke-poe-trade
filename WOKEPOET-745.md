---
id: WOKEPOET-745
title: >-
  Loot filter: rare gear looks (purple Big, rank text tints per rarity, one
  yellow hexagon)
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
    date: '2026-11-29T09:15:05.207Z'
    comment: Created ticket.
    id: a-2026-11-29t09-15-05-207z
  - type: comment
    user: Agent
    comment: PR 1152 merged.
    date: '2026-11-29T09:53:25.362Z'
    completionComment: true
    id: c-2026-11-29t09-53-25-362z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T09:53:25.362Z'
  - type: comment
    user: Agent
    comment: >-
      Merged 7ed9e213: rank text tints per rarity, Big purple, hexagon
      green/purple, red Tink-level exotic, fractured white, corrupted red edge,
      drop tier gold edge, WEIGHTS_V 4 migration. Tier font skipped (Guy).
    completionComment: true
    date: '2026-11-29T09:53:32.188Z'
    id: c-2026-11-29t09-53-32-188z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T09:53:33.038Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.848Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1152'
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
Guy 2026-11-29 picks on https://claude.ai/artifact/XAXk4Fs7M33hHwm2GEnAYE: keep grounds, Big dark purple 47,0,74 (edge only for a mark), map icon one yellow hexagon, base rank in text tint per rarity (rare golds, magic blues, white greys).
