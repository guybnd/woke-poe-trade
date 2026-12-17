---
id: WOKEPOET-1014
title: 'PoE 2 loot filter: size floor by square root of slots'
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:55:43.896Z'
    comment: Created ticket.
    id: a-2026-12-15t07-55-43-896z
  - type: activity
    user: Agent
    date: '2026-12-15T07:56:08.126Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-56-08-126z
  - type: comment
    user: Agent
    comment: >-
      Merged PR #1591 (28c941a). PoE 2 size floor is now √slots × Small's price
      (Strict: 2x2/1x4 from 2 ex, 2x4 from 2.83 ex); PoE 1 unchanged. Proof:
      filter-loot-per-slot.test.ts 6/6, new PoE 2 case fails on master (5.3 ex
      2x4 hidden), passes on branch; CI green.
    date: '2026-12-15T08:16:32.805Z'
    completionComment: true
    id: c-2026-12-15t08-16-32-805z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:16:32.805Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:16:37.837Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:20.727Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1591'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR** From Strict in PoE 2, a big item needed 1 ex for every slot it takes (2x4 = 8 ex), which hid 3–5 ex uniques. Guy picked option B: it needs the square root of its slots instead (2x2 = 2 ex, 2x4 ≈ 2.8 ex). PoE 1 is unchanged.

- `slotWeight(it)` in `currency-weights.ts`: PoE 2 = √slots, PoE 1 = slots. Used by `stacksFor`'s floor and the Alt+F card's floor.
- The size label tooltip in CurrencyTab says the new multiplier.
