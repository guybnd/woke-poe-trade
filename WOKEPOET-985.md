---
id: WOKEPOET-985
title: 'Added mods: stat group types (And, Not, If, Count, Weighted sum)'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-14T04:27:02.968Z'
    comment: Created ticket.
    id: a-2026-12-14t04-27-02-968z
  - type: comment
    user: Agent
    comment: 'Pick page: https://claude.ai/artifact/GNBdJy3GLwEm7tUAc47cH9'
    date: '2026-12-14T04:27:13.982Z'
    selfAttested: true
    id: c-2026-12-14t04-27-13-982z
  - type: activity
    user: Agent
    date: '2026-12-14T05:03:06.286Z'
    comment: Updated implementation link.
    id: a-2026-12-14t05-03-06-286z
  - type: comment
    user: Agent
    comment: >-
      PR 1553 merged: added mods in trade stat groups (And/Not/If/Count/Weighted
      sum/v2), picks B/T1/W1, PoE 1 + PoE 2 tested.
    date: '2026-12-14T05:03:07.429Z'
    completionComment: true
    id: c-2026-12-14t05-03-07-429z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T05:03:07.429Z'
  - type: comment
    user: Agent
    comment: Merged as 7d9d2aed9a.
    date: '2026-12-14T05:03:08.104Z'
    completionComment: true
    id: c-2026-12-14t05-03-08-104z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T05:03:08.104Z'
  - type: activity
    user: Agent
    date: '2026-12-14T05:43:21.943Z'
    comment: >-
      Follow-up PR 1555 merged: + group no longer adds a second And under an
      empty first group; every group has its own add line once there are
      several.
    id: a-2026-12-14t05-43-21-943z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:29.071Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1553'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Mods added under "Added" in the price check sit in trade-site stat groups: And, Not, If, Count, Weighted sum, Weighted sum v2. Works on trade (PoE 1) and trade2 (PoE 2); weighted sums need a signed-in search.

Pick page: https://claude.ai/artifact/GNBdJy3GLwEm7tUAc47cH9 (building the recommended picks: groups like the trade site, chip with menu, weight box per row).

Branch: stat-groups (worktree E:\Git\woke\wt\stat-groups).
