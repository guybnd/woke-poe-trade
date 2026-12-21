---
id: WOKEPOET-772
title: 'Card rewards: average a by-roll unique, estimate a corrupted one'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T03:14:41.344Z'
    comment: Created ticket.
    id: a-2026-11-30t03-14-41-344z
  - type: comment
    user: Agent
    comment: >-
      Merged in PR #1183. A card reward that poe.ninja prices only by roll now
      uses the average of those rolls; Mageblood goes from about 90 to about 822
      div at today's prices. A corrupted reward is priced as a clean copy. Both
      are marked ~ with the reason on hover, on the instant card, the card
      tooltip and the window's Full stack group.
    completionComment: true
    date: '2026-11-30T03:14:47.654Z'
    id: c-2026-11-30t03-14-47-654z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T03:14:49.394Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.403Z'
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1183'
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
Guy 2026-11-30: The Apothecary showed Mageblood at 85 div. poe.ninja prices Mageblood by flask roll only, and we took the cheapest (2 flasks). Fix: average the rolls; a corrupted reward is priced as a clean copy; both marked ~ (PR 1183).
