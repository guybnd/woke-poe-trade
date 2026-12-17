---
id: WOKEPOET-1046
title: 'Unique tooltips missing mods (PoE 2 0.5 amulets, PoE 1 Covens)'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T06:48:29.058Z'
    comment: Created ticket.
    id: a-2026-12-17t06-48-29-058z
  - type: activity
    user: Agent
    date: '2026-12-17T06:52:32.598Z'
    comment: Updated implementation link.
    id: a-2026-12-17t06-52-32-598z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1659'
---
> **TL;DR:** Hovering some uniques (Fellflight, Bonemeld…) showed only the name and price, no mods. Their tooltip data was never fetched; refreshed both games' unique data and made rebuilds keep entries.

Guy, 2026-12-17: "we missing a lot of tooltip info for uniques, just going over amulets i found like 10 missing" (ninja list, Fellflight hover).

- PoE 2: 35 in-game uniques had no poe2wiki entry → 6 after refresh (wiki has no page yet: Aegis Aurora, Aerisvane's Wings, Infernoclasp, Kingsguard, The Dancing Mirage).
- PoE 1: 65 → 53 (Covens Minor Idols and contracts poe.ninja doesn't list).
- Builders keep in-game uniques from the previous file; coverage test added.
