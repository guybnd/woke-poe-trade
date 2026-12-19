---
id: WOKEPOET-1071
title: 'Prices kept in divines, shown in your unit (PoE 1 + PoE 2)'
status: Todo
priority: High
effort: XL
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-19T04:44:12.265Z'
    comment: Created ticket.
    id: a-2026-12-19t04-44-12-265z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T04:44:13.792Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t04-44-13-792z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T04:44:13.792Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-19T05:15:30.434Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t05-15-30-434z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T05:15:30.510Z'
  - type: activity
    user: Agent
    date: '2026-12-19T05:35:48.697Z'
    comment: Updated implementation link.
    id: a-2026-12-19t05-35-48-697z
  - type: activity
    user: Agent
    date: '2026-12-19T05:35:51.332Z'
    comment: >-
      Step 1 merged (PR 1713): a unit per game (PoE 2 Exalted/Chaos/Divines, PoE
      1 Chaos/Divines) in Settings › Game & league › Prices, plus a right-click
      "Prices in" switch on any price. Divines shows every
      WPrice/formatChaos/price check value in divines. Tests: price-unit.test.ts
      (19), price-unit.spec.ts in PoE 1 + PoE 2; all CI green. Next:
      WOKEPOET-1073 (Loot tab), 1074 (typed fields, Market alerts), 1075
      (hand-written units, orb toggles, listings).
    id: a-2026-12-19t05-35-51-332z
needsAction: null
subtasks:
  - WOKEPOET-1073
  - WOKEPOET-1074
  - WOKEPOET-1075
  - WOKEPOET-1078
  - WOKEPOET-1079
  - WOKEPOET-1080
  - WOKEPOET-1086
  - WOKEPOET-1089
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1713'
---
> **TL;DR:** Store every price and price setting in divines. Show it in one unit per game (PoE 2: Exalted/Chaos/Divines, PoE 1: Chaos/Divines), switched in one place or by right-clicking any price. The loot filter stops drifting as exalts inflate.

Picks (artifact d6e352ff-e8bd-41c4-9f6d-62c9adc6104d, 2026-12-19): unit A, where A, filter A, move C, listings A, poe1 A, typed A.

## Scope
1. Core: a per-game unit setting in Settings › General, and right-click on any price to switch it in every window. The per-window orb toggles go.
2. Loot tab: thresholds, floors and rulers are kept in div and shown or typed in the user's unit. Move C: fresh divine defaults, and the user's old exalt or chaos numbers reset.
3. Market tracker min price and alerts are kept in div. Every typed price field uses the user's unit.
4. Hand-rolled "c"/"ex"/"div" text goes through the shared formatter. The three different "worth a divine" cutoffs become one.
5. Listings show the seller's currency, with the user's unit dimmed beside it.

Sweep notes: E:\Git\woke\scratch\div-units\sweep.html
