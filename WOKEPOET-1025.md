---
id: WOKEPOET-1025
title: >-
  Filter: mechanic stackables, tier 3+ gear and exceptional uniques show at
  higher strictness
status: In Progress
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-16T11:19:02.779Z'
    comment: Created ticket.
    id: a-2026-12-16t11-19-02-779z
  - type: activity
    user: Agent
    date: '2026-12-16T11:28:18.695Z'
    comment: Updated implementation link.
    id: a-2026-12-16t11-28-18-695z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1627'
---
> **TL;DR:** Three gaps in what the loot filter shows at stricter levels. Mechanic stackables (splinters, lifeforce, Expedition, Verisium) show through Very strict. Rares of drop tier 3+ and magic items of drop tier 4+ show through Very strict. Exceptional uniques (PoE 2) count as their price × a multiplier, with a floor of Small through Uber strict.

Guy's picks (2026-12-16, chat):
1. Mechanic stackables (splinters, lifeforce, Expedition currency, threads, PoE 2 Verisium/splinters): every stack shows through Very strict; from Uber, price decides. Shards stay out.
2. Drop tier 3+ rares and drop tier 4+ magic items: pinned (at least Small) through Very strict; from Uber, weights decide.
3. Exceptional uniques (PoE 2): price of the priciest unique on the base × multiplier: over-socketed ×25, over-quality ×5 at 21% rising per %, twice corrupted / Vaal unique mod ×50. Floor: at least Small through Uber strict. Uber plus: the multiplied price decides. Own rule above NeverSink's, not hidden by Uniques section/step offs.

Must work in PoE 1 and PoE 2 (PoE 1 has no exceptional uniques).
