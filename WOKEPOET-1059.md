---
id: WOKEPOET-1059
title: 'Loot filter (PoE 2): unique tablets always show at every Strictness'
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-18T02:28:57.507Z'
    comment: Created ticket.
---
> **TL;DR:** A unique Delirium Tablet (Clear Skies) was hidden on Very strict because the Tablet row matched it by base and used the plain tablet's price. Unique tablets now always show.

Guy 2026-12-18: "unique tablets should be always on on all tiers by default, they are not that common anyway to be spammy".

Fix: `uniquetablets` rule (Class Tablet, Rarity Unique) with the Vaal unique rules above the Loot rows (own-base2.ts). PR https://github.com/guybnd/woke-poe-trade/pull/1690
