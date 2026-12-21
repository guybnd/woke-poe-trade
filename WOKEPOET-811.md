---
id: WOKEPOET-811
title: >-
  Loot filter: hide unpriced, small gold, plain flasks and jewels at high
  strictness
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T16:58:17.406Z'
    comment: Created ticket.
    id: a-2026-11-30t16-58-17-406z
  - type: comment
    user: Agent
    comment: >-
      PR 1255 reviewed (separate adversarial review, findings fixed), CI green,
      merged a03cab9e.
    date: '2026-11-30T18:51:43.770Z'
    completionComment: true
    id: c-2026-11-30t18-51-43-770z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:51:43.770Z'
  - type: comment
    user: Agent
    comment: >-
      Merged a03cab9e. Unpriced/guessed = 1c; small gold and flasks <20% quality
      hide from Very strict; plain/rare jewels from Uber strict; preview drops
      quality 0; All loot/page step toggles reach sections with their own steps
      (tattoo root cause).
    completionComment: true
    date: '2026-11-30T18:51:52.277Z'
    id: c-2026-11-30t18-51-52-277z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:51:55.076Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.774Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1255'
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
Guy 2026-11-30: tattoo + Boundless Realms still showing with Normal/Small "off"; small gold, life flasks, rare jewels at Uber plus.

- Tattoo: Currency page's own ruler kept Normal from 2.8c; All loot's Normal only squeezed (explained, no fix).
- Unpriced/guessed = 1c; small gold off from Very strict; flasks <20% quality off from Very strict; plain/rare jewels off from Uber strict; preview drops quality 0.

PR https://github.com/guybnd/woke-poe-trade/pull/1255
