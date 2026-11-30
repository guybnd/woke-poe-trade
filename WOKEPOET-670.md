---
id: WOKEPOET-670
title: 'PoE2 9: price check audit, PoE1-only sections behind has()'
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
  - price-check
createdBy: Agent
updatedBy: Agent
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
needsAction: null
---
Price check audit (~70 files): PoE1-only sections (Vestigial, Foulborn, Eldritch, Heist, catalysts, Chance it) behind has().
