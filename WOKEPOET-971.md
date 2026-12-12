---
id: WOKEPOET-971
title: 'PoE 2: traps show no DPS in price check'
status: In Progress
priority: High
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-12T16:06:15.868Z'
    comment: Created ticket.
---
> **TL;DR** 1.0 trap weapons (class TrapTool) weren't in the app's weapon list, so the price check showed no DPS rows. Fix in PR 1514.

Guy asked (12 Dec, playing 1.0) why traps don't show DPS. Cause: ItemCategory had no TrapTool entry, so WEAPON.has() was false. PR https://github.com/guybnd/woke-poe-trade/pull/1514 adds ItemCategory.Trap, weapon.trap trade category, pDPS importance and swap slot.
