---
id: WOKEPOET-971
title: 'PoE 2: traps show no DPS in price check'
status: Released
priority: High
effort: XS
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T16:06:15.868Z'
    comment: Created ticket.
    id: a-2026-12-12t16-06-15-868z
  - type: activity
    user: Agent
    date: '2026-12-12T16:20:04.350Z'
    comment: Updated implementation link.
    id: a-2026-12-12t16-20-04-350z
  - type: comment
    user: Agent
    comment: >-
      PR 1514 merged: ItemCategory.Trap (TrapTool) is a weapon, so traps get
      DPS/pDPS/eDPS/APS rows, the weapon.trap category, a swap slot, category
      title and trade allowance label. Tests: poe2-price-rows (RareTrap.txt),
      parity snapshot, PoE 1 weapon tests.
    date: '2026-12-12T16:20:10.088Z'
    completionComment: true
    id: c-2026-12-12t16-20-10-088z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T16:20:10.088Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T16:20:12.629Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:04.563Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1514'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** 1.0 trap weapons (class TrapTool) weren't in the app's weapon list, so the price check showed no DPS rows. Fix in PR 1514.

Guy asked (12 Dec, playing 1.0) why traps don't show DPS. Cause: ItemCategory had no TrapTool entry, so WEAPON.has() was false. PR https://github.com/guybnd/woke-poe-trade/pull/1514 adds ItemCategory.Trap, weapon.trap trade category, pDPS importance and swap slot.
