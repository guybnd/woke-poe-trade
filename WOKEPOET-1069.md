---
id: WOKEPOET-1069
title: 'Price check (PoE 2): Vaal Orb outcome shows "Not recognized modifier"'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T15:25:14.977Z'
    comment: Created ticket.
    id: a-2026-12-18t15-25-14-977z
  - type: activity
    user: Agent
    date: '2026-12-18T15:41:50.158Z'
    comment: Updated implementation link.
    id: a-2026-12-18t15-41-50-158z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1704: PoE 2 "{ Corruption Enhancement }" headers now read as
      corruption enchantments, so Vaal outcomes get trade2's enchant filter
      instead of "Not recognized modifier". Open: a few Orb of Sacrifice upgrade
      lines have only implicit ids in our stats data and still show as unknown,
      same as the plain copy.
    date: '2026-12-18T15:41:56.511Z'
    completionComment: true
    id: c-2026-12-18t15-41-56-511z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T15:41:56.511Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T15:41:58.938Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.706Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1704'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** A corrupted PoE 2 helmet's Vaal outcome "19% reduced Attribute Requirements" showed as "implicit — Not recognized modifier". The advanced copy's `{ Corruption Enhancement }` header was read as an implicit; trade2 only lists Vaal outcomes as enchant. Fixed in PR 1704.
