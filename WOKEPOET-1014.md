---
id: WOKEPOET-1014
title: 'PoE 2 loot filter: size floor by square root of slots'
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1591'
---
> **TL;DR** From Strict in PoE 2, a big item needed 1 ex for every slot it takes (2x4 = 8 ex), which hid 3–5 ex uniques. Guy picked option B: it needs the square root of its slots instead (2x2 = 2 ex, 2x4 ≈ 2.8 ex). PoE 1 is unchanged.

- `slotWeight(it)` in `currency-weights.ts`: PoE 2 = √slots, PoE 1 = slots. Used by `stacksFor`'s floor and the Alt+F card's floor.
- The size label tooltip in CurrencyTab says the new multiplier.
