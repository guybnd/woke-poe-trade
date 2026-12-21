---
id: WOKEPOET-1059
title: 'Loot filter (PoE 2): unique tablets always show at every Strictness'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T02:28:57.507Z'
    comment: Created ticket.
    id: a-2026-12-18t02-28-57-507z
  - type: activity
    user: Agent
    date: '2026-12-18T02:33:59.903Z'
    comment: Updated implementation link.
    id: a-2026-12-18t02-33-59-903z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1690 (d347ac458): PoE 2 unique tablets always show at every
      Strictness via a uniquetablets rule above the Loot rows. Test in
      loot-filter-parity.test.ts fails on master (tier s1), passes on branch; CI
      green.
    date: '2026-12-18T02:34:02.525Z'
    completionComment: true
    id: c-2026-12-18t02-34-02-525z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T02:34:02.526Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T02:34:04.703Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.806Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1690'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** A unique Delirium Tablet (Clear Skies) was hidden on Very strict because the Tablet row matched it by base and used the plain tablet's price. Unique tablets now always show.

Guy 2026-12-18: "unique tablets should be always on on all tiers by default, they are not that common anyway to be spammy".

Fix: `uniquetablets` rule (Class Tablet, Rarity Unique) with the Vaal unique rules above the Loot rows (own-base2.ts). PR https://github.com/guybnd/woke-poe-trade/pull/1690
