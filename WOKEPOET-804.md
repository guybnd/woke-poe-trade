---
id: WOKEPOET-804
title: 'PoE 2 currency art: own chaos/divine/exalt icons + tier marks'
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:51:43.289Z'
    comment: Created ticket.
    id: a-2026-11-30t14-51-43-289z
  - type: comment
    user: Agent
    comment: >-
      Merged as PR 1233. PoE 2 coin art everywhere + game-style II/III tier
      marks on the instant card. Look of the tier mark open until Guy sees it
      live.
    date: '2026-11-30T15:46:12.539Z'
    completionComment: true
    id: c-2026-11-30t15-46-12-539z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T15:46:12.539Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1233: PoE 2 coin art (ui/coins.ts, images/poe2/), PoE 1
      unchanged; II/III tier overlay like the game's on the instant card
      (poe2/TierArt.vue).
    completionComment: true
    date: '2026-11-30T15:46:18.879Z'
    id: c-2026-11-30t15-46-18-879z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T15:46:38.557Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.930Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1233'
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
Guy's screenshot: a PoE 2 Perfect Chaos Orb priced with PoE 1 chaos icons. In PoE 2 every price coin uses PoE 2 art (images/poe2/, coinSrc in ui/coins.ts); PoE 1 untouched. Greater/Perfect orbs share the plain orb's art in the game files (Metadata CurrencyRerollRare2/3 → Art CurrencyRerollRare), so the instant card marks the tier II/III (poe2/TierArt.vue). Branch poe2-coins.
