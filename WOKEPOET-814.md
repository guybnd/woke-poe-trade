---
id: WOKEPOET-814
title: 'PoE 2 Regex library starters: waystones, rares, runes (brief 23)'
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
    date: '2026-11-30T17:34:57.054Z'
    comment: Created ticket.
    id: a-2026-11-30t17-34-57-054z
  - type: comment
    user: Agent
    comment: >-
      Merged in PR 1257 (squash ddc27f1ad2). PoE 2 starter searches added once
      to a "PoE 2" folder of the Regex library.
    date: '2026-11-30T18:17:36.402Z'
    completionComment: true
    id: c-2026-11-30t18-17-36-402z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T18:17:36.402Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 starter searches (5 waystone, 5 rare, 3 rune) added once to a "PoE
      2" folder of the Regex library when it opens in PoE 2. Pick A built; pick
      page https://claude.ai/artifact/RSvCh3qNDU5Cu3KXZg27se. Open: `\b` in "All
      runes" not yet confirmed in game.
    completionComment: true
    date: '2026-11-30T18:17:46.280Z'
    id: c-2026-11-30t18-17-46-280z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T18:18:03.928Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.805Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1257'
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
Starter stash searches for PoE 2 in a "PoE 2" folder of the Regex library, added once when the library opens in PoE 2. PR https://github.com/guybnd/woke-poe-trade/pull/1257. Pick page (option A built): https://claude.ai/artifact/RSvCh3qNDU5Cu3KXZg27se
