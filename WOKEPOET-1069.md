---
id: WOKEPOET-1069
title: 'Price check (PoE 2): Vaal Orb outcome shows "Not recognized modifier"'
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-18T15:25:14.977Z'
    comment: Created ticket.
---
> **TL;DR:** A corrupted PoE 2 helmet's Vaal outcome "19% reduced Attribute Requirements" showed as "implicit — Not recognized modifier". The advanced copy's `{ Corruption Enhancement }` header was read as an implicit; trade2 only lists Vaal outcomes as enchant. Fixed in PR 1704.
