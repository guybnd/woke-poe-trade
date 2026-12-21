---
id: WOKEPOET-670
title: 'PoE2 9: price check audit, PoE1-only sections behind has()'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
  - price-check
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:17.061Z'
    comment: Created ticket.
    id: a-2026-11-28t00-51-17-061z
  - type: activity
    user: Agent
    date: '2026-11-28T00:51:17.061Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-11-28t00-51-17-061z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T16:51:56.260Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t16-51-56-260z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T16:51:56.260Z'
  - type: activity
    user: Agent
    date: '2026-11-30T16:51:57.682Z'
    comment: >-
      Full PoE 2 price check audit started (Guy: "needs a loooooot of love"): 3
      hunters (parsing + live trade2 requests, look/wording vs PoE 1,
      prices/currency/ninja). Worktree wt\poe2-pc-audit, branch poe2-pc-audit.
    id: a-2026-11-30t16-51-57-682z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T17:32:50.175Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t17-32-50-175z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T17:32:50.182Z'
  - type: activity
    user: Agent
    date: '2026-11-30T18:04:17.659Z'
    comment: >-
      Audit done: 47 findings (27 sure bugs in branches poe2-pc-rows /
      poe2-pc-prices, 12 picks, 7 unverified). List:
      E:\Git\woke\scratch\poe2-pc-audit\bug-list.md. Pick page:
      https://claude.ai/artifact/SiwFxqEcQek8sTThbn1Aey
    id: a-2026-11-30t18-04-17-659z
  - type: activity
    user: Agent
    date: '2026-11-30T20:40:19.576Z'
    comment: >-
      Merged: PR 1274 (prices/listings, 14 fixes + poedb search) and PR 1275
      (rows/trade2 request, 13 fixes + thousands commas, Runic Ward, repeated
      bases). Next: option A of the 12 picks.
    id: a-2026-11-30t20-40-19-576z
  - type: comment
    user: Agent
    comment: >-
      All merged: PRs 1274, 1275 (27 sure bugs + follow-ups), 1283, 1280 (option
      A of the 12 picks). Picks page
      https://claude.ai/artifact/SiwFxqEcQek8sTThbn1Aey has no picks yet; any
      change from A is a follow-up.
    date: '2026-11-30T23:18:37.448Z'
    completionComment: true
    id: c-2026-11-30t23-18-37-448z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-30T23:18:37.448Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 price check audit: 47 findings. Sure bugs fixed in PR 1274
      (prices/listings/poedb search) and PR 1275 (rows/trade2 request); option A
      of 12 picks built in PR 1283 (rows, families) and PR 1280 (exalt units,
      Exalted paid-in/exchange, thin by volume, Runes of Aldur, tier marks).
      Open/unverified items listed in memory poe2-pc-audit.
    completionComment: true
    date: '2026-11-30T23:18:42.117Z'
    id: c-2026-11-30t23-18-42-117z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T23:18:47.830Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.560Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1280'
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
Price check audit (~70 files): PoE1-only sections (Vestigial, Foulborn, Eldritch, Heist, catalysts, Chance it) behind has().
